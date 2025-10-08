-- Seed clients for acme_corporation
INSERT INTO acme_corporation.clients (company_name, contact_name, email, phone, address) VALUES
    ('TechStart Inc', 'Robert Chen', 'robert@techstart.com', '+1-555-0101', '123 Innovation Dr, San Francisco, CA 94107'),
    ('Digital Solutions Ltd', 'Maria Garcia', 'maria@digitalsolutions.com', '+1-555-0102', '456 Tech Blvd, Austin, TX 78701'),
    ('CloudNet Corp', 'James Wilson', 'james@cloudnet.com', '+1-555-0103', '789 Cloud Ave, Seattle, WA 98101');

-- Seed clients for ajax_corporation
INSERT INTO ajax_corporation.clients (company_name, contact_name, email, phone, address) VALUES
    ('Global Enterprises', 'Lisa Anderson', 'lisa@globalent.com', '+1-555-0201', '321 Commerce St, New York, NY 10001'),
    ('Future Systems', 'Michael Brown', 'michael@futuresys.com', '+1-555-0202', '654 Future Ln, Boston, MA 02101'),
    ('DataFlow Inc', 'Sarah Johnson', 'sarah@dataflow.com', '+1-555-0203', '987 Data Way, Chicago, IL 60601');

-- Seed clients for purchase_workspace
INSERT INTO purchase_workspace.clients (company_name, contact_name, email, phone, address) VALUES
    ('Innovate Partners', 'Alex Turner', 'alex@innovatepartners.com', '+1-555-0301', '111 Partner Pl, Denver, CO 80201'),
    ('Prime Ventures', 'Emma Davis', 'emma@primeventures.com', '+1-555-0302', '222 Venture St, Atlanta, GA 30301'),
    ('NextGen Solutions', 'Chris Martinez', 'chris@nextgensol.com', '+1-555-0303', '333 Solution Ave, Miami, FL 33101'),
    ('Alpha Industries', 'Sophie White', 'sophie@alphaindustries.com', '+1-555-0304', '444 Industrial Rd, Phoenix, AZ 85001');
